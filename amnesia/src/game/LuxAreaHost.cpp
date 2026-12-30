// Host ops of the Rust area updates (rust/src/luxmap/aupd.rs): the engine objects liquid, sticky, slime, insanity and flashback areas reach.

#include "LuxArea.h"
#include "LuxMap.h"
#include "LuxPlayer.h"
#include "LuxPlayerState.h"
#include "LuxPlayerHelpers.h"
#include "LuxEffectHandler.h"
#include "LuxInsanityHandler.h"
#include "LuxEnemy.h"
#include "LuxProp.h"
#include "LuxMessageHandler.h"
#include "LuxHelpFuncs.h"
#include "RustLuxMapA13.h"

struct OhplAreaHost
{
	static OhplA13S Str(const tString &asStr)
	{
		OhplA13S s = { reinterpret_cast<const unsigned char*>(asStr.data()), asStr.size() };
		return s;
	}
	static void Splash(iLuxArea *apArea, iPhysicsMaterial *apMaterial, iPhysicsBody *apBody, float afSurfaceY)
	{
		if(apMaterial==NULL) return;
		cSurfaceData *pSurface = apMaterial->GetSurfaceData();
		float fSpeed;
		if(apBody->IsCharacter())
			fSpeed = apBody->GetCharacterBody()->GetForceVelocity().Length();
		else
			fSpeed = apBody->GetLinearVelocity().Length();
		cSurfaceImpactData *pImpact = pSurface->GetImpactDataFromSpeed(fSpeed);
		if(pImpact == NULL) return;
		cVector3f vEffectPos = cMath::MatrixMul(apBody->GetLocalMatrix(),apBody->GetMassCentre());
		vEffectPos.y = afSurfaceY+0.01f;
		cWorld *pWorld = apArea->GetMap()->GetWorld();
		if(pImpact->GetPSName() != "")
		{
			cParticleSystem *pPS = pWorld->CreateParticleSystem("Splash", pImpact->GetPSName(),1);
			if(pPS) pPS->SetPosition(vEffectPos);
		}
		if(pImpact->GetSoundName() != "")
		{
			cSoundEntity *pSound = pWorld->CreateSoundEntity("Splash",pImpact->GetSoundName(),true);
			if(pSound) pSound->SetPosition(vEffectPos);
		}
	}
	static void AreaOp(OhplA13A *a)
	{
		iLuxArea *pArea = (iLuxArea*)a->p[0];
		cWorld *pWorld = (cWorld*)a->p[1];
		switch(a->i[0])
		{
		case 0:
		{
			cLuxMap *pMap = gpBase->mpCurrentMapLoading;
			if(pMap == NULL) break;
			tString sName((const char*)a->s[0].p, a->s[0].n);
			if(a->i[1] < 0)
			{
				cLuxRope *pRope = hplNew(cLuxRope, (sName, a->i[2], pMap));
				a->r = (uintptr_t)static_cast<iLuxEntity*>(pRope);
				a->p[1] = (uintptr_t)pRope->mpA7Area;
			}
			else
			{
				cLuxAreaRs *pNew = hplNew(cLuxAreaRs, (sName, a->i[2], pMap, (eLuxAreaType)a->i[1]));
				a->r = (uintptr_t)static_cast<iLuxEntity*>(pNew);
				a->p[1] = (uintptr_t)pNew->mpA7Area;
			}
			break;
		}
		case 1:
		{
			iPhysicsWorld *pPhysics = pWorld->GetPhysicsWorld();
			iPhysicsBody *pBody = pPhysics->CreateBody(pArea->GetName(), pPhysics->CreateBoxShape(cVector3f(a->f[0], a->f[1], a->f[2]), NULL));
			pBody->SetCollide(false);
			pBody->SetCollideCharacter(false);
			pBody->SetMatrix(*reinterpret_cast<const cMatrixf*>(a->m));
			pBody->SetUserData(pArea);
			pArea->mpBody = pBody;
			break;
		}
		case 3:
		{
			iLuxEntity *pEntity = (iLuxEntity*)a->p[0];
			pEntity->GetMap()->AddEntity(pEntity);
			break;
		}
		case 5: pArea->GetMap()->GetPhysicsWorld()->DestroyBody((iPhysicsBody*)a->p[1]); break;
		case 6: ((iPhysicsBody*)a->p[1])->StaticLinearMove(cVector3f(a->f[0], a->f[1], a->f[2])); break;
		}
	}
	static OhplA13S Lend(const tString &asStr)
	{
		static tString sLent;
		sLent = asStr;
		return Str(sLent);
	}
	static tString In(const OhplA13S &aStr)
	{
		return tString(reinterpret_cast<const char*>(aStr.p), aStr.n);
	}
	static void VarOp(OhplA13A *a)
	{
		iAreaLoader *pLoader = (iAreaLoader*)a->p[0];
		tString sKey = In(a->s[0]);
		switch(a->i[0])
		{
		case 0: a->f[0] = pLoader->GetVarFloat(sKey, a->f[0]); break;
		case 1: a->i[1] = pLoader->GetVarInt(sKey, a->i[1]); break;
		case 2: a->i[1] = pLoader->GetVarBool(sKey, a->i[1] != 0); break;
		case 3: a->rs[0] = Lend(pLoader->GetVarString(sKey, In(a->s[1]))); break;
		}
	}
	static void MaterialOp(OhplA13A *a)
	{
		if(a->i[0] == 1)
		{
			a->rs[0] = Lend(((iPhysicsMaterial*)a->p[0])->GetName());
			return;
		}
		iLuxEntity *pArea = (iLuxEntity*)a->p[0];
		cWorld *pWorld = (cWorld*)a->p[1];
		iPhysicsWorld *pPhysics = pWorld ? pWorld->GetPhysicsWorld() : pArea->GetMap()->GetPhysicsWorld();
		tString sName = In(a->s[0]);
		iPhysicsMaterial *pMaterial = pPhysics->GetMaterialFromName(sName);
		if(pMaterial == NULL)
			Error("Could not load physics material '%s' for liquid area '%s'!\n", sName.c_str(), pArea->GetName().c_str());
		a->r = (uintptr_t)pMaterial;
	}
	static void BodyIdOp(OhplA13A *a)
	{
		if(a->i[0] == 0)
		{
			iPhysicsBody *pBody = (iPhysicsBody*)a->p[0];
			a->i[1] = static_cast<iLuxEntity*>(pBody->GetUserData())->GetID();
			a->i[2] = pBody->GetUniqueID();
			return;
		}
		iLuxEntity *pEntity = ((iLuxEntity*)a->p[0])->GetMap()->GetEntityByID(a->i[1]);
		if(pEntity == NULL || pEntity->GetEntityType() != eLuxEntityType_Prop)
		{
			Error("Could not load prop with id %d\n", a->i[1]);
			return;
		}
		iLuxProp *pProp = static_cast<iLuxProp*>(pEntity);
		iPhysicsBody *pBody = pProp->GetBodyFromID(a->i[2]);
		if(pBody == NULL)
			Error("Could not load body with id %d in prop '%s'\n", a->i[2], pProp->GetName().c_str());
		a->r = (uintptr_t)pBody;
	}
	static void DocOp(OhplA13A *a)
	{
		static iXmlDocument *pDoc = NULL;
		cResources *pResources = gpBase->mpEngine->GetResources();
		switch(a->i[0])
		{
		case 0:
		{
			tString sFile = In(a->s[0]);
			pDoc = pResources->LoadXmlDocument(sFile);
			if(pDoc == NULL)
				Error("Could not load '%s' for rope '%s'. Using set variables instead!\n", sFile.c_str(), ((iLuxEntity*)a->p[0])->GetName().c_str());
			a->i[1] = pDoc != NULL;
			break;
		}
		case 1: a->f[0] = pDoc->GetAttributeFloat(In(a->s[0]), 0); break;
		case 2: a->rs[0] = Lend(pDoc->GetAttributeString(In(a->s[0]), "")); break;
		case 3:
			pResources->DestroyXmlDocument(pDoc);
			pDoc = NULL;
			break;
		}
	}
	static void UiOp(OhplA13A *a)
	{
		switch(a->i[0])
		{
		case 0:
		{
			iLuxEntity *pEntity = (iLuxEntity*)a->p[0];
			a->i[1] = pEntity->GetInteractCallback() != "";
			a->i[2] = pEntity->GetCustomFocusCrossHair();
			a->f[0] = gpBase->mpPlayer->GetSanity();
			a->p[1] = eLuxFocusCrosshair_Default;
			a->p[2] = eLuxFocusCrosshair_Grab;
			a->p[3] = eLuxFocusCrosshair_Ladder;
			a->p[4] = eLuxFocusCrosshair_LastEnum;
			break;
		}
		case 1: gpBase->mpMessageHandler->SetMessage(kTranslate(In(a->s[0]), In(a->s[1])), 0); break;
		case 2: gpBase->mpHelpFuncs->PlayGuiSoundData(In(a->s[0]), eSoundEntryType_Gui); break;
		}
	}
	static void LadderOp(OhplA13A *a)
	{
		iCharacterBody *pChar = gpBase->mpPlayer->GetCharacterBody();
		switch(a->i[0])
		{
		case 0:
		{
			cVector3f vSize = pChar->GetShape(0)->GetSize();
			cVector3f vPos = pChar->GetPosition();
			cVector3f vLadder = static_cast<iLuxArea*>((iLuxEntity*)a->p[0])->mpBody->GetWorldPosition();
			a->f[0] = vSize.x; a->f[1] = vSize.y; a->f[2] = vSize.z;
			a->f[3] = vPos.x; a->f[4] = vPos.y; a->f[5] = vPos.z;
			a->f[6] = vLadder.x; a->f[7] = vLadder.y; a->f[8] = vLadder.z;
			break;
		}
		case 1: a->i[1] = pChar->CheckCharacterFits(cVector3f(a->f[0], a->f[1], a->f[2]), false, 0, NULL, kEpsilonf); break;
		case 2:
			cLuxPlayerStateVars::SetupLadder(static_cast<cLuxAreaRs*>((iLuxEntity*)a->p[0]), cVector3f(a->f[0], a->f[1], a->f[2]));
			gpBase->mpPlayer->ChangeState(eLuxPlayerState_Ladder);
			break;
		}
	}
	static void Op(int32_t alOp, OhplA13A *a)
	{
		static std::vector<iPhysicsBody*> vBodies;
		static tString sTmp;
		switch(alOp)
		{
		case 100:
			a->f[0] = gpBase->mpEngine->GetStepSize();
			break;
		case 101:
		{
			iLuxArea *pArea = (iLuxArea*)a->p[0];
			a->p[1] = (uintptr_t)pArea->mpBody;
			a->p[2] = (uintptr_t)pArea->GetMap()->GetPhysicsWorld();
			cVector3f vSize = pArea->mpBody->GetShape()->GetSize();
			a->f[3] = vSize.x; a->f[4] = vSize.y; a->f[5] = vSize.z;
			break;
		}
		case 102:
			vBodies.clear();
			((iPhysicsWorld*)a->p[0])->GetBodiesInBV(((iPhysicsBody*)a->p[1])->GetBoundingVolume(), &vBodies);
			a->i[0] = (int32_t)vBodies.size();
			a->r = (uintptr_t)vBodies.data();
			break;
		case 103:
		{
			iPhysicsBody *pBody = (iPhysicsBody*)a->p[0];
			bool bAllowed = false;
			if(a->i[0]) bAllowed = gpBase->mpPlayer->GetCurrentStateData()->AllowBuoyancy(pBody);
			bool bActive = false;
			float fDistSqr = 0;
			if(a->i[0] && bAllowed)
			{
				bActive = pBody->GetBuoyancyActive();
				fDistSqr = cMath::Vector3DistSqr(gpBase->mpPlayer->GetCamera()->GetPosition(), pBody->GetLocalPosition());
			}
			a->i[1] = bAllowed;
			a->i[2] = bActive;
			a->f[0] = fDistSqr;
			break;
		}
		case 104:
			Splash((iLuxArea*)a->p[1], (iPhysicsMaterial*)a->p[2], (iPhysicsBody*)a->p[0], a->f[0]);
			break;
		case 106:
		{
			cLuxPlayer *pPlayer = gpBase->mpPlayer;
			iCharacterBody *pChar = ((iPhysicsBody*)a->p[0])->GetCharacterBody();
			bool bIsPlayer = pChar == pPlayer->GetCharacterBody();
			iLuxEnemy *pEnemy = bIsPlayer ? NULL : (iLuxEnemy*)pChar->GetUserData();
			a->i[0] = bIsPlayer;
			a->i[1] = pEnemy != NULL;
			a->i[2] = bIsPlayer ? pPlayer->IsInWater() : (pEnemy ? pEnemy->IsInWater() : false);
			break;
		}
		case 107:
		{
			iLuxArea *pArea = (iLuxArea*)a->p[0];
			iPhysicsMaterial *pMaterial = (iPhysicsMaterial*)a->p[2];
			iCharacterBody *pChar = ((iPhysicsBody*)a->p[1])->GetCharacterBody();
			bool bEnter = a->i[1] == 1;
			if(a->i[0])
			{
				cLuxPlayer *pPlayer = gpBase->mpPlayer;
				if(bEnter)
				{
					pPlayer->SetIsInWater(true);
					pPlayer->SetWaterSpeedMul(a->f[1]);
					if(pMaterial) pPlayer->SetWaterStepSound(pMaterial->GetSurfaceData()->GetStepType());
					Splash(pArea, pMaterial, pChar->GetCurrentBody(), a->f[0]);
				}
				else pPlayer->SetIsInWater(false);
			}
			else
			{
				iLuxEnemy *pEnemy = (iLuxEnemy*)pChar->GetUserData();
				if(bEnter)
				{
					pEnemy->SetInWater(true);
					pEnemy->SetWaterSurfaceY(a->f[0]);
					pEnemy->SetWaterSurfaceData(pMaterial->GetSurfaceData());
				}
				else pEnemy->SetInWater(false);
			}
			break;
		}
		case 109:
		{
			iPhysicsBody *pBody = (iPhysicsBody*)a->p[0];
			iPhysicsBody *pAreaBody = (iPhysicsBody*)a->p[1];
			if(a->i[0])
				a->i[0] = cMath::CheckPointInBVIntersection(cMath::MatrixMul(pBody->GetLocalMatrix(),pBody->GetMassCentre()), *pAreaBody->GetBoundingVolume());
			else
				a->i[0] = cMath::CheckBVIntersection(*pBody->GetBoundingVolume(), *pAreaBody->GetBoundingVolume());
			break;
		}
		case 111:
			gpBase->mpPlayer->GetCurrentStateData()->OnAttachBodyToStickyArea((iPhysicsBody*)a->p[0]);
			break;
		case 112:
		{
			iLuxEntity *pEntity = (iLuxEntity*)a->p[0];
			if(a->i[0] == 0) a->i[1] = pEntity ? (int)pEntity->GetFullGameSave() : -1;
			else if(pEntity) pEntity->SetFullGameSave(a->i[1] != 0);
			break;
		}
		case 114:
		{
			iLuxArea *pArea = (iLuxArea*)a->p[0];
			cWorld *pWorld = pArea->GetMap()->GetWorld();
			tString sName((const char*)a->s[0].p, a->s[0].n);
			if(a->i[0] == 0)
			{
				cSoundEntity *pSound = pWorld->CreateSoundEntity(a->i[1] ? "DetachSound" : "AttachSound", sName, true);
				if(pSound) pSound->SetPosition(pArea->mpBody->GetWorldPosition());
			}
			else
			{
				cParticleSystem *pPS = pWorld->CreateParticleSystem(a->i[1] ? "DetachPS" : "AttachPS", sName, 1);
				if(pPS) pPS->SetMatrix(pArea->mpBody->GetWorldMatrix());
			}
			break;
		}
		case 117:
			a->i[0] = ((iLuxArea*)a->p[0])->CollidesWithPlayer();
			break;
		case 118:
			((iLuxEntity*)a->p[0])->SetActive(a->i[0] != 0);
			break;
		case 119:
			gpBase->mpPlayer->GiveDamage(a->f[0], 1, eLuxDamageType_BloodSplat, true, false);
			break;
		case 120:
			((iLuxEntity*)a->p[0])->PlaySound("SlimeAttack", tString((const char*)a->s[0].p, a->s[0].n), true, false);
			break;
		case 121:
		{
			iLuxArea *pArea = (iLuxArea*)a->p[0];
			cParticleSystem *pPS = pArea->GetMap()->GetWorld()->CreateParticleSystem("SlimeAttack", tString((const char*)a->s[0].p, a->s[0].n), 1);
			if(pPS) pPS->SetPosition(pArea->mpBody->GetLocalPosition());
			break;
		}
		case 122:
			gpBase->mpEffectHandler->GetScreenShake()->Start(a->f[0], 0.5, 0.1, 0.3f);
			break;
		case 123:
			if(a->i[0] == 0) a->i[0] = gpBase->mpInsanityHandler->NewEventIsPossible();
			else gpBase->mpInsanityHandler->StartEvent();
			break;
		case 124:
		{
			gpBase->mpPlayer->GetHelperFlashback()->Start(tString((const char*)a->s[0].p, a->s[0].n), tString((const char*)a->s[1].p, a->s[1].n));
			break;
		}
		case 133:
			AreaOp(a);
			break;
		case 140:
			VarOp(a);
			break;
		case 141:
			if(a->i[0] == 0) a->f[0] = gpBase->mpGameCfg->GetFloat(In(a->s[0]), In(a->s[1]), a->f[0]);
			else a->rs[0] = Lend(gpBase->mpGameCfg->GetString(In(a->s[0]), In(a->s[1]), ""));
			break;
		case 142:
			if(a->i[0] == 0) gpBase->PreloadSound(In(a->s[0]));
			else gpBase->PreloadParticleSystem(In(a->s[0]));
			break;
		case 143:
			MaterialOp(a);
			break;
		case 144:
			BodyIdOp(a);
			break;
		case 145:
		{
			iLuxEntity *pEntity = (iLuxEntity*)a->p[0];
			if(a->i[0] == 0) pEntity->SetMaxFocusDistance(a->f[0]);
			else if(a->i[0] == 1) pEntity->SetPlayerLookAtCallback(In(a->s[0]), a->i[1] != 0);
			else pEntity->SetPlayerInteractCallback(In(a->s[0]), a->i[1] != 0);
			break;
		}
		case 146:
			DocOp(a);
			break;
		case 147:
			UiOp(a);
			break;
		case 148:
			LadderOp(a);
			break;
		case 130:
		{
			iLuxArea *pArea = static_cast<iLuxArea*>((iLuxEntity*)a->p[0]);
			a->i[0] = (int32_t)pArea->GetAreaType();
			a->p[1] = (uintptr_t)pArea;
			a->p[2] = (uintptr_t)pArea->mpA7Area;
			a->p[3] = (uintptr_t)pArea->GetMap()->GetA7();
			break;
		}
		case 131:
		{
			cLuxRope *pRope = static_cast<cLuxRope*>((iLuxEntity*)a->p[0]);
			a->i[0] = pRope->mpRope != NULL;
			if(pRope->mpRope)
			{
				cVector3f s = pRope->mpRope->GetStartParticle()->GetPosition(), e = pRope->mpRope->GetEndParticle()->GetPosition();
				a->f[0] = pRope->mpRope->GetTotalLength();
				a->f[1] = s.x; a->f[2] = s.y; a->f[3] = s.z; a->f[4] = e.x; a->f[5] = e.y; a->f[6] = e.z;
			}
			break;
		}
		case 132:
			if(a->i[0] == 0) a->i[1] = gpBase->mpPlayer->IsInWater();
			else gpBase->mpPlayer->GetCharacterBody()->SetPosition(cVector3f(a->f[0], a->f[1], a->f[2]));
			break;
		}
	}
};
void OhplAreaHostOp(int32_t alOp, OhplA13A *a)
{
	OhplAreaHost::Op(alOp, a);
}