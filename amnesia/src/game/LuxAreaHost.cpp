// Host ops of the Rust area updates (rust/src/luxmap/aupd.rs): the engine objects liquid, sticky, slime, insanity and flashback areas reach.

#include "LuxArea.h"
#include "LuxMap.h"
#include "LuxPlayer.h"
#include "LuxPlayerState.h"
#include "LuxPlayerHelpers.h"
#include "LuxEffectHandler.h"
#include "LuxInsanityHandler.h"
#include "LuxEnemy.h"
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
			cLuxAreaRs *pNew = hplNew(cLuxAreaRs, (tString((const char*)a->s[0].p, a->s[0].n), a->i[2], pMap, (eLuxAreaType)a->i[1]));
			a->r = (uintptr_t)static_cast<iLuxArea*>(pNew);
			a->p[1] = (uintptr_t)pNew->mpA7Area;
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
		case 2: static_cast<cLuxAreaRs*>(pArea)->LoadVars((iAreaLoader*)a->p[2], pWorld); break;
		case 3: pArea->GetMap()->AddEntity(pArea); break;
		case 4: pArea->SetupAfterLoad(pWorld); break;
		case 5: pArea->GetMap()->GetPhysicsWorld()->DestroyBody((iPhysicsBody*)a->p[1]); break;
		case 6: ((iPhysicsBody*)a->p[1])->StaticLinearMove(cVector3f(a->f[0], a->f[1], a->f[2])); break;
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