#include "LuxEnemy.h"

#include "LuxMap.h"
#include "LuxMapHelper.h"
#include "LuxMapHandler.h"
#include "LuxPlayer.h"
#include "LuxEffectHandler.h"
#include "LuxEffectRenderer.h"
#include "LuxDebugHandler.h"
#include "LuxHelpFuncs.h"
#include "LuxProp.h"
#include "LuxProp_Object.h"
#include "LuxMoveState.h"
#include "LuxPlayerHelpers.h"
#include "LuxMusicHandler.h"
#include "LuxGlobalDataHandler.h"
#include "LuxProgressLogHandler.h"

// Host table of the Rust enemy logic: one engine call per op, no decisions.

static void A4Put(float *apDest, const cVector3f &avV)
{
	apDest[0] = avV.x; apDest[1] = avV.y; apDest[2] = avV.z;
}

template<class T> static int A4Resize(cContainerVec<T> &avDest, size_t alSize, OhplA4Io *apIo)
{
	avDest.Resize(alSize);
	apIo->p[1] = avDest.mvVector.data();
	apIo->i[2] = sizeof(T);
	return (int)alSize;
}

OhplA4Host iLuxEnemy::A4Host()
{
	OhplA4Host host;
	host.ctx = this;
	host.call = &iLuxEnemy::A4Call;
	host.nav = mNav;
	host.base = &mA4;
	host.en = mpEn;
	return host;
}

uint64_t iLuxEnemy::Life(uint32_t alOp, const OhplA4Io &aIo)
{
	OhplA4Host a4 = A4Host();
	return ohpl_ae_life(&mA4, &a4, alOp, &aIo);
}

void iLuxEnemy::FillGame(OhplAeGame &aGame)
{
	cLuxPlayer *pPlayer = gpBase->mpPlayer;
	aGame.map = GetMap()->GetA7();
	aGame.body = mpCharBody;
	aGame.playerBody = pPlayer->GetCharacterBody();
	aGame.attackSize = &mNormalAttackSize;
	aGame.normalDamage = &mNormalAttackDamage;
	aGame.doorDamage = &mBreakDoorAttackDamage;
	aGame.name = GetNameData(&aGame.nameLen);
	aGame.music = gpBase->mpMusicHandler->GetHandle();
	aGame.terror = pPlayer->GetTerror();
	aGame.lightLevel = pPlayer->GetHelperLightLevel()->GetNormalLightLevel();
	aGame.avgSpeed = pPlayer->GetAvgSpeed();
	aGame.playerHealth = pPlayer->GetHealth();
	aGame.active = IsActive();
	aGame.playerDead = pPlayer->IsDead();
	aGame.lantern = pPlayer->GetHelperLantern()->IsActive();
	aGame.crouching = pPlayer->GetCurrentMoveState() == eLuxMoveState_Normal && pPlayer->GetCurrentMoveStateData()->IsCrouching();
	aGame.triggersDisabled = TriggersDisabled();
	aGame.activateSoundAllowed = gpBase->mpGlobalDataHandler->GetEnemyActivateSoundAllowed();
}

int iLuxEnemy::A4Call(void *apEnemy, unsigned alOp, OhplA4Io *apIo)
{
	iLuxEnemy *pEnemy = static_cast<iLuxEnemy*>(apEnemy);
	cLuxPlayer *pPlayer = gpBase->mpPlayer;
	cAnimationState *pAnim = static_cast<cAnimationState*>(apIo->p[0]);
	cSoundEntity *pSound = static_cast<cSoundEntity*>(apIo->p[0]);
	float *f = apIo->f;

	switch(alOp)
	{
	case kOhplA4Op_NODE_CONTAINER:
	{
		tString sType = cString::SetFileExt(cString::GetFileName(pEnemy->msFileName),"");
		cAINodeContainer *pNodes = pEnemy->GetMap()->GetWorld()->CreateAINodeContainer(sType, "Default", pEnemy->mpCharBody->GetSize(), false, 2, 6, 5.0f, 0.41f);
		apIo->p[0] = pNodes;
		apIo->p[1] = pNodes ? pNodes->GetGraph() : NULL;
		return 0;
	}
	case kOhplA4Op_NO_NODE_CONTAINER:	Error("No node container found for enemy '%s'\n", pEnemy->GetName().c_str()); return 0;
	case kOhplA4Op_STEP_SIZE:		f[0] = gpBase->mpEngine->GetStepSize(); return 0;
	case kOhplA4Op_RAND_RECT:		f[0] = cMath::RandRectf(f[0], f[1]); return 0;
	case kOhplA4Op_UPDATE_STEP:		pEnemy->Life(kOhplAeLife_Step, *apIo); return 0;

	case kOhplA4Op_PATROL_NODE:
	{
		cLuxEnemyPatrolNode &node = pEnemy->mvPatrolNodes[apIo->i[0]];
		apIo->i[1] = node.mpNode->GetID();
		apIo->i[2] = node.mbLoopAnimation;
		f[0] = node.mfWaitTime;
		apIo->p[1] = (void*)node.msAnimation.c_str();
		apIo->p[2] = node.mpNode;
		return 0;
	}
	case kOhplA4Op_ANIM_NAME:		apIo->p[1] = (void*)pAnim->GetName().c_str(); return 0;
	case kOhplA4Op_PS_EXISTS:		return pEnemy->GetMap()->GetWorld()->ParticleSystemExists(pEnemy->mvParticleSystems[apIo->i[0]]) ? 1 : 0;
	case kOhplA4Op_PS_LOST:
		pEnemy->mvParticleSystems[apIo->i[0]] = NULL;
		Warning("particle system %d in %s does not exist anymore!\n", apIo->i[0], pEnemy->GetName().c_str());
		return 0;
	case kOhplA4Op_NODE_ID:			return static_cast<cAINode*>(apIo->p[0])->GetID();
	case kOhplA4Op_NODE_FROM_ID:	apIo->p[1] = static_cast<cAINodeContainer*>(apIo->p[0])->GetNodeFromID(apIo->i[0]); return 0;
	case kOhplA4Op_SAVE_RESIZE:
	{
		iLuxEnemy_SaveData &d = *static_cast<iLuxEnemy_SaveData*>(apIo->p[0]);
		switch(apIo->i[0])
		{
		case kOhplAePart_Patrol:		return A4Resize(d.mvPatrolNodes, pEnemy->mvPatrolNodes.size(), apIo);
		case kOhplAePart_PS:			return A4Resize(d.mvPS, pEnemy->mvParticleSystems.size(), apIo);
		case kOhplAePart_Lights:		return A4Resize(d.mvLights, pEnemy->mvLights.size(), apIo);
		case kOhplAePart_Billboards:	return A4Resize(d.mvBillboards, pEnemy->mvBillboards.size(), apIo);
		case kOhplAePart_Messages:		return A4Resize(d.mvMessages, apIo->i[1], apIo);
		case kOhplAePart_PathIds:		return A4Resize(d.mPathfinder.mvPathNodeIds, apIo->i[1], apIo);
		}
		return 0;
	}
	case kOhplA4Op_SAVE_PART:
	{
		iLuxEnemy_SaveData &d = *static_cast<iLuxEnemy_SaveData*>(apIo->p[0]);
		int i = apIo->i[1];
		switch(apIo->i[0])
		{
		case kOhplAePart_PS:			d.mvPS[i].FromPS(pEnemy->mvParticleSystems[i]); break;
		case kOhplAePart_Lights:		d.mvLights[i].FromLight(pEnemy->mvLights[i]); break;
		case kOhplAePart_Billboards:	d.mvBillboards[i].FromBillboard(pEnemy->mvBillboards[i]); break;
		case kOhplAePart_Mesh:			d.mMeshEntity.FromMeshEntity(pEnemy->mpMeshEntity); break;
		case kOhplAePart_Body:			d.mCharBody.FromBody(pEnemy->mpCharBody); break;
		}
		return 0;
	}

	case kOhplA4Op_LOAD_PART:
	{
		iLuxEnemy_SaveData &d = *static_cast<iLuxEnemy_SaveData*>(apIo->p[0]);
		int i = apIo->i[1];
		switch(apIo->i[0])
		{
		case kOhplAePart_PS:			static_cast<cEnginePS_SaveData*>(apIo->p[1])->ToPS(pEnemy->mvParticleSystems[i]); break;
		case kOhplAePart_Lights:		d.mvLights[i].ToLight(pEnemy->mvLights[i]); break;
		case kOhplAePart_Billboards:	d.mvBillboards[i].ToBillboard(pEnemy->mvBillboards[i]); break;
		case kOhplAePart_Mesh:			d.mMeshEntity.ToMeshEntity(pEnemy->mpMeshEntity); break;
		case kOhplAePart_Body:			d.mCharBody.ToBody(pEnemy->mpCharBody); break;
		}
		return 0;
	}
	case kOhplA4Op_PART_COUNT:
		switch(apIo->i[0])
		{
		case kOhplAePart_Patrol:		return (int)pEnemy->mvPatrolNodes.size();
		case kOhplAePart_PS:			return (int)pEnemy->mvParticleSystems.size();
		case kOhplAePart_Lights:		return (int)pEnemy->mvLights.size();
		case kOhplAePart_Billboards:	return (int)pEnemy->mvBillboards.size();
		}
		return 0;
	case kOhplA4Op_PS_NAME:			apIo->p[1] = (void*)pEnemy->mvParticleSystems[apIo->i[0]]->GetName().c_str(); return 0;
	case kOhplA4Op_PS_REMOVE:
	{
		auto it = pEnemy->mvParticleSystems.begin() + apIo->i[0];
		pEnemy->GetMap()->GetWorld()->DestroyParticleSystem(*it);
		pEnemy->mvParticleSystems.erase(it);
		return 0;
	}
	case kOhplA4Op_ADD_PATROL_NODE:
		pEnemy->AddPatrolNode(static_cast<cAINode*>(apIo->p[0]), f[0], static_cast<const char*>(apIo->p[1]), apIo->i[0] != 0);
		return 0;
	case kOhplA4Op_NO_PATROL_NODE:	Error("Could not find patrol node id: %d for '%s'!\n", apIo->i[0], pEnemy->GetName().c_str()); return 0;

	case kOhplA4Op_WATER:
		apIo->p[0] = pEnemy->mA4.curAnim;
		apIo->p[1] = pEnemy->mpWaterSurfaceData;
		f[0] = pEnemy->mfWaterSurfaceY;
		return pEnemy->mbInWater ? 1 : 0;
	case kOhplA4Op_ANIM_EVENT_COUNT:	return pAnim->GetEventNum();
	case kOhplA4Op_ANIM_EVENT:		f[0] = pAnim->GetEvent(apIo->i[0])->mfTime; return pAnim->GetEvent(apIo->i[0])->mType;
	case kOhplA4Op_WATER_SPLASH:
	{
		cWorld *pWorld = pEnemy->GetMap()->GetWorld();
		const char *sFile = static_cast<const char*>(apIo->p[0]), *sName = static_cast<const char*>(apIo->p[1]);
		iEntity3D *pSplash = NULL;
		if(apIo->i[0] == kOhplAeSplash_PS)	pSplash = pWorld->CreateParticleSystem(sName, sFile, 1);
		else								pSplash = pWorld->CreateSoundEntity(sName, sFile, true);
		if(pSplash) pSplash->SetPosition(cVector3f(f[0], f[1], f[2]));
		return 0;
	}

	case kOhplA4Op_ANIM_NAME_EQ:	return pAnim->GetName() == static_cast<const char*>(apIo->p[1]) ? 1 : 0;
	case kOhplA4Op_ANIM_IS_ACTIVE:	return pAnim->IsActive() ? 1 : 0;
	case kOhplA4Op_ANIM_IS_OVER:	return pAnim->IsOver() ? 1 : 0;
	case kOhplA4Op_ANIM_FIND:		apIo->p[1] = pEnemy->mpMeshEntity->GetAnimationStateFromName(static_cast<const char*>(apIo->p[0])); return 0;
	case kOhplA4Op_WARN_NO_ANIM:	Warning("Animation '%s' does not exist!\n", static_cast<const char*>(apIo->p[0])); return 0;
	case kOhplA4Op_ANIM_SET_ACTIVE:	pAnim->SetActive(apIo->i[0] != 0); return 0;
	case kOhplA4Op_ANIM_FADE_OUT:	pAnim->FadeOut(f[0]); return 0;
	case kOhplA4Op_ANIM_IS_FADING:	return pAnim->IsFading() ? 1 : 0;
	case kOhplA4Op_ANIM_SET_WEIGHT:	pAnim->SetWeight(f[0]); return 0;
	case kOhplA4Op_ANIM_FADE_IN:	pAnim->FadeIn(f[0]); return 0;
	case kOhplA4Op_ANIM_SET_LOOP:	pAnim->SetLoop(apIo->i[0] != 0); return 0;
	case kOhplA4Op_ANIM_REL_TIME:	f[0] = pAnim->GetRelativeTimePosition(); return 0;
	case kOhplA4Op_ANIM_SET_REL_TIME:	pAnim->SetRelativeTimePosition(f[0]); return 0;
	case kOhplA4Op_ANIM_SET_TIME:	pAnim->SetTimePosition(f[0]); return 0;
	case kOhplA4Op_ANIM_IS_LOOPING:	return pAnim->IsLooping() ? 1 : 0;
	case kOhplA4Op_ANIM_PREV_TIME:	f[0] = pAnim->GetPreviousTimePosition(); return 0;
	case kOhplA4Op_ANIM_EVENT_TIME:	f[0] = pAnim->GetSpecialEventTime(); return 0;
	case kOhplA4Op_ANIM_TIME:		f[0] = pAnim->GetTimePosition(); return 0;
	case kOhplA4Op_ANIM_SET_SPEED:	pAnim->SetSpeed(f[0]); return 0;
	case kOhplA4Op_ANIM_LENGTH:		f[0] = pAnim->GetLength(); return 0;

	case kOhplA4Op_SOUND_EXISTS:	return pEnemy->GetMap()->GetWorld()->SoundEntityExists(pSound, apIo->i[0]) ? 1 : 0;
	case kOhplA4Op_SOUND_FADE_OUT:	pSound->FadeOut(f[0]); return 0;
	case kOhplA4Op_SOUND_CREATE:	apIo->p[1] = pEnemy->PlaySound(pEnemy->msAmbientSound[apIo->i[0]]); return 0;
	case kOhplA4Op_SOUND_ID:		return pSound->GetCreationID();
	case kOhplA4Op_AMBIENT_EMPTY:	return pEnemy->msAmbientSound[apIo->i[0]] == "" ? 1 : 0;

	case kOhplA4Op_CAM_COLLIDE_MESH:
		return pPlayer->GetCamera()->GetFrustum()->CollideBoundingVolume(pEnemy->mpMeshEntity->GetBoundingVolume()) != eCollision_Outside ? 1 : 0;
	case kOhplA4Op_CAM_POS:			A4Put(f, pPlayer->GetCamera()->GetPosition()); return 0;
	case kOhplA4Op_PLAYER_SANITY:	f[0] = pPlayer->GetSanity(); return 0;
	case kOhplA4Op_SUBMESH_NUM:		return pEnemy->mpMeshEntity->GetSubMeshEntityNum();
	case kOhplA4Op_ADD_GLOW:		gpBase->mpEffectRenderer->AddEnemyGlow(pEnemy->mpMeshEntity->GetSubMeshEntity(apIo->i[0]), f[0]); return 0;
	case kOhplA4Op_LIGHT_LEVEL_AT:	f[0] = gpBase->mpMapHelper->GetLightLevelAtPos(cVector3f(f[0], f[1], f[2])); return 0;
	case kOhplA4Op_MESH_VISIBLE:	return pEnemy->mpMeshEntity->IsVisible() ? 1 : 0;

	case kOhplA4Op_FADE_TO_SMOKE:	pEnemy->FadeToSmoke(apIo->i[0] != 0); return 0;
	case kOhplA4Op_GROUND_RAY:
	{
		float fDist = 0;
		cVector3f vNormal;
		bool bHit = gpBase->mpMapHelper->GetClosestCharCollider(cVector3f(f[0], f[1], f[2]), cVector3f(0,-1,0), 0.5f, &fDist, &vNormal, NULL);
		f[3] = fDist;
		return bHit ? 1 : 0;
	}
	case kOhplA4Op_SET_ENTITY_OFFSET:
	{
		cMatrixf mtxOffset = pEnemy->m_mtxCharMeshOffset;
		mtxOffset.SetTranslation(mtxOffset.GetTranslation() + cVector3f(0,-f[0],0));
		pEnemy->mpCharBody->SetEntityOffset(mtxOffset);
		return 0;
	}

	case kOhplA4Op_DEBUG_DAMAGE:	gpBase->mpDebugHandler->AddMessage(_W("Enemy damage ") + cString::ToStringW(f[0]), false); return 0;
	case kOhplA4Op_ON_DAMAGE:		pEnemy->OnDamage(f[0], apIo->i[0]); return 0;
	case kOhplA4Op_CALLBACK_DEATH:	pEnemy->RunCallbackFunc(apIo->i[0] ? "OnAutoDisabled" : "OnDeath"); return 0;
	case kOhplA4Op_ATTACK_SHAPE:
	{
		const cEnemyAttackSizeData &aSize = *static_cast<const cEnemyAttackSizeData*>(apIo->p[0]);
		const cEnemyAttackDamageData &aDamage = *static_cast<const cEnemyAttackDamageData*>(apIo->p[1]);
		cMatrixf mtxShape;
		pEnemy->Life(kOhplAeLife_DamageShapeMatrix, {{&mtxShape, (void*)&aSize.mvOffset}});
		bool bHitPlayer = false;
		bool bHit = gpBase->mpMapHelper->ShapeDamage(pEnemy->GetAttackShape(aSize.mlShapeIdx), mtxShape, pEnemy->mpCharBody->GetPosition(),
													aDamage.mfMinDamage*f[0], aDamage.mfMaxDamage*f[0],
													aDamage.mfForce, aDamage.mfMaxImpulse,
													aDamage.mlStrength, aDamage.mfHitSpeed,
													aDamage.mDamageType, aDamage.mWeaponHitType,
													false, aDamage.mbCheckPlayer, aDamage.mbCheckProps, true,
													&bHitPlayer);
		return (bHit ? 1 : 0) | (bHitPlayer ? 2 : 0);
	}
	case kOhplA4Op_ATTACK_HIT_SOUND:	pEnemy->PlaySound(static_cast<const cEnemyAttackDamageData*>(apIo->p[0])->msHitSound); return 0;

	case kOhplA4Op_BODY_EXISTS:		return pEnemy->mpCharBody ? 1 : 0;
	case kOhplA4Op_MESH_EXISTS:		return pEnemy->mpMeshEntity ? 1 : 0;
	case kOhplA4Op_MESH_SET_ACTIVE:	pEnemy->mpMeshEntity->SetActive(apIo->i[0] != 0); pEnemy->mpMeshEntity->SetVisible(apIo->i[0] != 0); return 0;
	case kOhplA4Op_ON_RESET_PROPERTIES:	pEnemy->OnResetProperties(); return 0;
	case kOhplA4Op_BODY_SET_FEET:	pEnemy->mpCharBody->SetFeetPosition(cVector3f(f[0], f[1], f[2])); return 0;

	case kOhplA4Op_FRUSTUM_BODY:
	{
		eCollision view = pPlayer->GetCamera()->GetFrustum()->CollideBoundingVolume(pEnemy->mpCharBody->GetCurrentBody()->GetBoundingVolume());
		return view == eCollision_Inside ? 2 : (view != eCollision_Outside ? 1 : 0);
	}
	case kOhplA4Op_FRUSTUM_BODY_AT:
	{
		cBoundingVolume bv;
		bv = *pEnemy->mpCharBody->GetCurrentBody()->GetBoundingVolume();
		bv.SetPosition(cVector3f(f[0], f[1], f[2]));
		return pPlayer->GetCamera()->GetFrustum()->CollideBoundingVolume(&bv) != eCollision_Outside ? 1 : 0;
	}

	case kOhplA4Op_FOOD_BEGIN:
	{
		pEnemy->mvA4Entities.clear();
		cLuxEntityIterator it = pEnemy->GetMap()->GetEntityIterator();
		while(it.HasNext()) pEnemy->mvA4Entities.push_back(it.Next());
		return (int)pEnemy->mvA4Entities.size();
	}
	case kOhplA4Op_FOOD_IS_OBJECT:
	{
		iLuxEntity *pEntity = pEnemy->mvA4Entities[apIo->i[0]];
		if(pEntity->GetEntityType() != eLuxEntityType_Prop) return 0;
		return static_cast<iLuxProp*>(pEntity)->GetPropType() == eLuxPropType_Object ? 1 : 0;
	}
	case kOhplA4Op_FOOD_IS_FOOD:
	{
		cLuxProp_Object *pObject = static_cast<cLuxProp_Object*>(pEnemy->mvA4Entities[apIo->i[0]]);
		apIo->p[1] = pObject;
		return pObject->IsFood() ? 1 : 0;
	}
	case kOhplA4Op_FOOD_LOWEST_Y:	f[0] = static_cast<cLuxProp_Object*>(pEnemy->mvA4Entities[apIo->i[0]])->GetBody(0)->GetBoundingVolume()->GetMin().y; return 0;
	case kOhplA4Op_FOOD_POS:		A4Put(f, static_cast<cLuxProp_Object*>(pEnemy->mvA4Entities[apIo->i[0]])->GetBody(0)->GetLocalPosition()); return 0;

	case kOhplA4Op_BODY_RIGHT_UP_FWD:
		A4Put(f, pEnemy->mpCharBody->GetRight());
		A4Put(f+3, pEnemy->mpCharBody->GetUp());
		A4Put(f+6, pEnemy->mpCharBody->GetForward());
		return 0;

	case kOhplA4Op_GAME:			pEnemy->FillGame(*static_cast<OhplAeGame*>(apIo->p[0])); return 1;
	case kOhplA4Op_BODY_BV:
	{
		iPhysicsBody *pBody = apIo->i[0] ? static_cast<iCharacterBody*>(apIo->p[0])->GetCurrentBody() : static_cast<iPhysicsBody*>(apIo->p[0]);
		apIo->p[1] = pBody->GetBoundingVolume();
		return 0;
	}
	case kOhplA4Op_CHAR_SET_ACTIVE:	static_cast<iCharacterBody*>(apIo->p[0])->SetActive(apIo->i[0] != 0); return 0;
	case kOhplA4Op_TERROR:
		switch(apIo->i[0])
		{
		case kOhplAeTerror_Set:			pPlayer->SetTerror(f[0]); break;
		case kOhplAeTerror_AddEnemy:	pPlayer->AddTerrorEnemy(pEnemy); break;
		case kOhplAeTerror_RemoveEnemy:	pPlayer->RemoveTerrorEnemy(pEnemy); break;
		}
		return 0;
	case kOhplA4Op_ATTACH_ENTITY:	apIo->p[1] = static_cast<iLuxEntity*>(apIo->p[0])->GetAttachEntity(); return 0;
	case kOhplA4Op_SWING_DOOR:
	{
		iLuxEntity *pEntity = static_cast<iLuxEntity*>(apIo->p[0]);
		if(pEntity->GetEntityType() != eLuxEntityType_Prop || pEntity->GetDestroyMe()) return 0;
		iLuxProp *pDoor = static_cast<iLuxProp*>(pEntity);
		if(pDoor->GetPropType() != eLuxPropType_SwingDoor || pDoor->GetBodyNum() <= apIo->i[0]) return 0;
		apIo->p[1] = pDoor->GetBody(apIo->i[0]);
		apIo->p[2] = pDoor->GetMainBody();
		apIo->i[1] = pDoor->GetID();
		return pDoor->GetBodyNum();
	}
	case kOhplA4Op_MESSAGE:
	{
		const char *sText = static_cast<const char*>(apIo->p[0]);
		switch(apIo->i[0])
		{
		case kOhplAeMessage_Debug:		gpBase->mpDebugHandler->AddMessage(cString::To16Char(sText), false); break;
		case kOhplAeMessage_Progress:	gpBase->mpProgressLogHandler->AddLog(eLuxProgressLogLevel_Low, sText); break;
		case kOhplAeMessage_Fatal:		FatalError("%s", sText); break;
		case kOhplAeMessage_Error:		Error("%s", sText); break;
		}
		return 0;
	}
	case kOhplA4Op_SOUND_PLAY:		apIo->p[1] = pEnemy->PlaySound(static_cast<const char*>(apIo->p[0])); return 0;
	case kOhplA4Op_ACTIVATE_SOUND_MADE:	gpBase->mpGlobalDataHandler->SetEnemyActivateSoundMade(); return 0;
	case kOhplA4Op_DEACTIVATE:		pEnemy->SetActive(false); return 0;
	case kOhplA4Op_DRAW:
	{
		iLowLevelGraphics *pGfx = pEnemy->mpNavDraw->GetLowLevelGfx();
		cColor color(f[7], f[8], f[9], f[10]);
		switch(apIo->i[0])
		{
		case kOhplAeDraw_LastKnown:
		case kOhplAeDraw_SightRange:
		case kOhplAeDraw_Sphere:	pGfx->DrawSphere(cVector3f(f[0], f[1], f[2]), f[6], color); break;
		case kOhplAeDraw_Line:		pGfx->DrawLine(cVector3f(f[0], f[1], f[2]), cVector3f(f[3], f[4], f[5]), color); break;
		case kOhplAeDraw_Body:		pEnemy->mpCharBody->GetCurrentBody()->RenderDebugGeometry(pGfx, color); break;
		case kOhplAeDraw_Shape:
			pEnemy->GetMap()->GetPhysicsWorld()->RenderShapeDebugGeometry(pEnemy->GetAttackShape(0), *static_cast<cMatrixf*>(apIo->p[0]), pGfx, color);
			break;
		}
		return 0;
	}
	case kOhplA4Op_MESH_SET_VISIBLE:	pEnemy->mpMeshEntity->SetVisible(apIo->i[0] != 0); return 0;
	case kOhplA4Op_MESH_ILLUMINATION:	pEnemy->mpMeshEntity->SetIlluminationAmount(f[0]); return 0;
	case kOhplA4Op_LIGHT_COLOR:
	{
		cColor col = pEnemy->mvLights[apIo->i[0]]->GetDiffuseColor();
		f[0] = col.r; f[1] = col.g; f[2] = col.b; f[3] = col.a;
		return 0;
	}
	case kOhplA4Op_SET_LIGHT_COLOR:	pEnemy->mvLights[apIo->i[0]]->SetDiffuseColor(cColor(f[0], f[1], f[2], f[3])); return 0;
	case kOhplA4Op_LIGHTS_VISIBLE:
		for(size_t i=0; i<pEnemy->mvLights.size(); ++i) pEnemy->mvLights[i]->SetVisible(apIo->i[0] != 0);
		return 0;
	case kOhplA4Op_FX_RESET:
		gpBase->mpEffectHandler->GetImageTrail()->FadeTo(0, 1);
		pPlayer->FadeAspectMulTo(1.0f, 10.0f);
		pPlayer->FadeFOVMulTo(1.0f,1.0f);
		return 0;
	case kOhplA4Op_FADE_ALPHA:		gpBase->mpEffectHandler->GetFade()->SetDirectAlpha(f[0]); return 0;
	case kOhplA4Op_GUI_PLAY:
	{
		cSoundEntry *pEntry = gpBase->mpEngine->GetSound()->GetSoundHandler()->PlayGui(static_cast<const char*>(apIo->p[0]), true, 1.0f);
		apIo->p[1] = pEntry;
		if(pEntry) apIo->i[1] = pEntry->GetId();
		return 0;
	}
	case kOhplA4Op_GUI_VALID:		return gpBase->mpEngine->GetSound()->GetSoundHandler()->IsValid(static_cast<cSoundEntry*>(apIo->p[0]), apIo->i[0]) ? 1 : 0;
	case kOhplA4Op_GUI_VOLUME:		static_cast<cSoundEntry*>(apIo->p[0])->FadeVolumeMulTo(f[0], 10.0f); return 0;
	case kOhplA4Op_GUI_FADE_OUT:	static_cast<cSoundEntry*>(apIo->p[0])->FadeOut(f[0]); return 0;
	case kOhplA4Op_FOOD_BODY:		apIo->p[1] = static_cast<cLuxProp_Object*>(apIo->p[0])->GetBody(0); return 0;
	case kOhplA4Op_BODY_IMPULSE:	static_cast<iPhysicsBody*>(apIo->p[0])->AddImpulse(cVector3f(f[0], f[1], f[2])); return 0;
	case kOhplA4Op_FOOD_DAMAGE:
	{
		cLuxProp_Object *pFood = static_cast<cLuxProp_Object*>(apIo->p[0]);
		pFood->GiveDamage(f[0], apIo->i[0]);
		f[0] = pFood->GetHealth();
		return 0;
	}
	}
	return 0;
}
